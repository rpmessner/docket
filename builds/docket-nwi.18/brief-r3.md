# Brief: docket-nwi.18

## This build
- Ticket: docket-nwi.18
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/allocation on feat/docket-nwi.18-allocation
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): allocation
- Base: 4693bad7efdc9ee4b565583aa5f06f3c77869b36
- Report: ~/dev/utils/docket/builds/docket-nwi.18/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build the picked design 'Allocation' from design question docket-q-9073b161f99a12e4, matching its pictures, against real data.


## This round
Publish refused: it needs the comparison pictures recaptured from exact revisions. The tip is now 7a8bc2ed (the cached origin ref is current; don't fetch).
1. Merge origin/feat/docket-dnc.37.3-split-desk (7a8bc2ed) into your branch.
2. With your capture driver, recapture each approved change (full, lent, panel, crowded, error, far): before.png on 7a8bc2ed and after.png on your merged head, same crop, into builds/docket-nwi.18/evidence/compare/<change>/{before,after}.png.
3. Add to report-r2.md the line 'Captured: 7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e <your merged head sha>'. A clean merge with the focused footer, remote and slots tests passing needs no new full gate.
4. Commit on your branch. Never push. Then send your report path.

## Read first
- tickets/docket-nwi.18.md
- builds/docket-nwi.18/report.md and its evidence (the design round and its prototype)
- docket question show docket-q-9073b161f99a12e4 (the picked option's pictures)
- crates/docket-window and crates/docket-core slots: what the round touched
- AGENTS.md (headless sway for captures, never the owner's desktop)


## Tickets
docket-nwi.18

## Skills
- tdd
- verify-before-claiming
- ux-critique


## Decisions already made
- Build 'Allocation' as pictured; port the logic from the prototype, not its throwaway fixture.
- Read slot data from docket capacity's reading, not the window's own pickup count.
- Capture after pictures at the same widths and themes as the design round, for the PR.
- Window tests at the existing seams.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-nwi.18 docket-q-9073b161f99a12e4 acf3825a576151edf95eb2c5c0f3cb862f589b9b67f51c3fa4dde200bf4b461b Allocation

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.18 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/allocation. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
