# Brief: docket-nwi.30

## This build
- Ticket: docket-nwi.30
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.30 on fix/docket-nwi.30-rank-unchanged
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): rankcache
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-nwi.30/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-nwi.30: when nothing an idle slot rank depends on has changed since the last rank, the 3 s slot reader skips or reuses it instead of rereading about 300 ticket bodies and replaying history, while grants and expiry stay exact.


## This round
Main now passes the full gate: docket-p9m.19.9 merged as pull request 506 (`a5152365`). Your work was reviewed and accepted; only the gate is missing.

1. Fetch and merge `origin/main` into your branch, with a plain merge commit. Resolve small conflicts yourself. If a conflict needs a design decision or is more than about 30 lines, stop and tell me.
2. Rerun your focused tests.
3. Run the final gate from your brief's Done when once, from the main checkout's root. The gate takes turns through the gate queue, so waiting is normal.
4. Write `report-rN.md`, the next free number: the merge commit, the test and gate results, and anything that changed. Send `[<ticket> report] PATH`.

Don't push or open a pull request. The machine is loaded: keep the `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3` prefix.

## Read first
- `AGENTS.md`; `docket show docket-nwi.30` in `~/dev/utils/docket`.
- `builds/docket-6fl/report.md`: the measurements, the scratch probe and what 6fl already changed in the slot reader (history cursor, reused validated repos).
- The slot reader, ranker and grant expiry code on 6fl's branch.


## Tickets
docket-nwi.30

## Skills
- `tdd`: first a test that an unchanged-input rank does no ticket reads, and tests that each input change (ticket, hold, Herdr build set, history tail, limits, and the clock crossing a grant's expiry) still re-ranks at once.
- `codebase-design` for what the rank's input key is; `code-review`, `verify-before-claiming`.


## Decisions already made
- Stack on docket-6fl (PR 485, waiting on approval): merge origin/fix/docket-6fl-idle-cpu into your branch first (a merge commit). The report must say this branch merges after #485.
- Rank policy, grants, history format and poll intervals stay as they are. Time is an input: a grant expiring, or a lent slot timing out, must re-rank on time even when nothing else changed.
- Measure with 6fl's probe (recreate it from its report if the /tmp copy is gone) in private headless Sway with fake gh and hc: idle background CPU with ranking on vs off, before and after. Never measure the owner's window.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.30 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.30 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.30 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.30. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
