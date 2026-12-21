# Brief: docket-elz

## This build
- Ticket: docket-elz
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/stagenode on feat/docket-elz-stage-nodes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): stagenode
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-elz/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-elz as the owner picked (Inline stage): on the ticket graph, a building ticket's node shows its current factory stage (review, correct, try-it...) in place of Building in the top row, with an 'Off graph' mark beside it when its last move was off the factory's graph; the epic map's building count becomes one text breakdown by stage with the off-graph subset after a divider. A ticket with no stage log still shows Building. The window refreshes when a stage log changes.


## This round

Your pull request conflicts with the integration branch feat/docket-dnc.37.3-split-desk, which has moved: 15 pull requests just merged (tip now 671c40a0), among them p9m.15 (carry checks), bzn (typed merge verdict), xsb, xg4.24/.25/.27/.28/.33/.34/.36, 3gh, 11u (write lock), p9m.14, p9m.17, ynu and nwi.27. The cached origin ref is current.

1. Merge origin/feat/docket-dnc.37.3-split-desk into your branch, with no rebase. Resolve each conflict by keeping both sides' intent. If a resolution needs a product decision, ask me before choosing.
2. Rerun your gates (scripts/gate.sh, plus any your report named). If the change is visual and the merge changed what your screens show, retake the after captures.
3. Update report.md with the merge commit, each conflict and how you resolved it, and the gate results at the new head. Send me its path. Don't push.

## Read first
- `AGENTS.md`; `docket show docket-elz` in `~/dev/utils/docket`; the design round's report `builds/docket-elz/report.md` and the picked pictures (graph-stages/inline.png, epic-map/inline.png at pr-assets 8b113907, under ~/dev/utils/docket-assets/docket-elz/); the design branch `design/docket-elz-stage-nodes` (tip 92974ab1) for the prototype's rendering; docket-core's loop_record.rs (the stage log reader).


## Tickets
docket-elz

## Skills
- `tdd`: window tests for the three cases in the ticket (mid-review shows review then try-it after a logged move without restart; off-graph shows the mark; no log shows Building).
- `ux-critique` against the picked pictures; `code-review`, `verify-before-claiming`.


## Decisions already made
- Match the picked Inline stage pictures exactly: graph-stages and epic-map are the only changes. Port the prototype's rendering logic from the design branch, not its made-up fixtures or throwaway hooks.
- Stages are read, never recorded: how stages are written, Board, List and Timeline, and the factory view (B, a separate ticket) are unchanged.
- Capture before and after for graph-stages and epic-map at 1198 dark and 658 light in headless sway with made-up data, into evidence/manifest.json with those change keys.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
docket-elz docket-q-b92e70578ea45c40 f4171d17c5fd2ab5eefc2f92aa3adfd15c597ae213434465b05fe8dcc6d541af Inline stage

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-elz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-elz report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-elz --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/stagenode. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
