# Brief: docket-1ph.7

## This build
- Ticket: docket-1ph.7
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-1ph.7 on fix/docket-1ph.7-undo-tabs
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): undoshots
- Base: c22fcdb2ff331906118d90556d1d5f88254671a4
- Report: ~/dev/utils/docket/builds/docket-1ph.7/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Take the native before/after captures for pull request #461 (the undo of the Needs you tab), so its Evidence carries 'Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 <head>'. Change no product code.


## Read first
- `AGENTS.md`; `docket show docket-1ph.7` in `~/dev/utils/docket`; builds/docket-1ph.7/pr.md (current body); builds/docket-d9w/report-r3.md 'Pictures' (how d9w made its three comparisons: compact-light, done-dark, wide-dark, made-up fixture, private headless Sway, 1x).


## Tickets
docket-1ph.7

## Skills
- `verify-before-claiming`.


## Decisions already made
- Your branch starts at the integration tip c22fcdb2. First run `git merge --ff-only origin/fix/docket-1ph.7-undo-needs-you` (the cached ref is bda2d60b, the undo docket-chat staged; #461 is open from it). Commit only build records on top; never touch crates/. The coordinator will publish from your branch and close #461 in its favour.
- Before = c22fcdb2 (Needs you tab); after = your head. Same fixture, widths and themes as d9w's three comparisons, so the pairs line up with #451's. Use d9w's capture driver from c22fcdb2's tree if it helps; for the after side, open Inbox in place of Open and Answered in place of Done.
- Put PNGs at builds/docket-1ph.7/evidence/compare/<change>/{before,after}.png with a manifest.json. Check each by eye: six tabs back after, Needs you before.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh via closeout gate with --gate-timeout 5400. Write report.md with the Captured line and send me its path. This is P0: the owner is waiting on it.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Specified: the owner described the look


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.7 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-1ph.7 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-1ph.7. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
