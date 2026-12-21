# Brief: docket-xg4.26

## This build
- Ticket: docket-xg4.26
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/graphbig on feat/docket-xg4.26-graph-large-epics
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): graphbig
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-xg4.26/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-xg4.26 as the owner picked: Caption strip, so the Graph opens readable for large epics: Epic map, the full epic title and the pager on row one; counts and zoom grouped tightly on row two; it opens at 65% centred on the Building and Blocked tickets, and Fit shows every ticket by ID with lighter edges.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 671c40a0), among them p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-xg4.26` and `builds/docket-xg4.26/report.md` (the Caption strip pictures and every pictured state) in `~/dev/utils/docket`. Approved pictures: `~/dev/utils/docket-assets/docket-xg4.26/`.


## Tickets
docket-xg4.26

## Skills
- `tdd`: pin each pictured state in a rendered window test first (opening zoom and centre, Fit), failing on the tip.
- `ux-critique`: compare your after captures against the picked pictures.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- The owner picked Caption strip on docket-q-1a2d7f6de2c9a97d, not the recommended Scan rail. Build only what's pictured; anything else stays as it is and goes in report.md's open list.
- xg4.24 (#440, unmerged) changes Graph node marks, toolbar and legend to the new status words; keep the existing marks here and note any overlap in report.md.
- For the PR, capture before/after pairs per approved change: before on the integration tip you last merged, after on your head, into builds/docket-xg4.26/evidence/compare/<change>/{before,after}.png, with 'Captured: <tip sha> <head sha>' in report.md.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-xg4.26 docket-q-1a2d7f6de2c9a97d d2a996aa25a8de67822044b7a448c333068a37e99ec480642eff8e002f196af7 Caption strip

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-xg4.26 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/graphbig. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
