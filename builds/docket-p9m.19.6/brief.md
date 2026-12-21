# Brief: docket-p9m.19.6

## This build
- Ticket: docket-p9m.19.6
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.19.6 on feat/docket-p9m.19.6-capacity-snapshots
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): idleslots
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.19.6/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.19.6: record a versioned per-read capacity snapshot in docket's wait history, so the collision report can say how often a slot sat idle while other approved work waited, and what collision checks would have changed about that.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.6` in `~/dev/utils/docket` (Touches lists every field).
- `builds/docket-p9m.19.4/report.md` and the collision report from docket-p9m.19.4 (PR 470, not merged): `scripts/collision_report.py` and its fixtures are on the cached `origin/feat/docket-p9m.19.4-score-week`.
- The wait history writer and reader (docket-nwi.11) and the slot ranker.


## Tickets
docket-p9m.19.6

## Skills
- `tdd` at the report seam: the ticket's fixture (an idle slot with a waiting eligible candidate reports the idle time; the counterfactual with a collision block reports what would have run) first.
- `codebase-design` for the snapshot record and its versioning; `code-review`, `verify-before-claiming`.


## Decisions already made
- Stack on #470: merge the cached origin/feat/docket-p9m.19.4-score-week into your branch first (a merge commit, no rebase or cherry-pick). The report must say this branch must merge after #470.
- docket-p9m.19.7 is building in parallel (t51p), also stacked on #470, and adds launch-to-PR joins to the same report. Keep your report changes to idle capacity and the counterfactual; don't restructure shared report code, so the two merge cleanly.
- Leave grants, rank and merge policy alone: the snapshot observes, it never changes a decision. State the journal growth bound per day and the replay cost, measured on a realistic day (several projects, a 3 s read cadence), and keep reads incremental where the existing journal is.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.6 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19.6 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.6. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
