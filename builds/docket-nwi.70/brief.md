# Brief: docket-nwi.70

## This build
- Ticket: docket-nwi.70
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.70-slot-show on feat/docket-nwi.70-slot-show
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.70-slot-show
- Base: 44abba5bde0587149783dcddf11e50bf8b1cd94c
- Report: ~/dev/utils/docket/builds/docket-nwi.70/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.70: add a read-only `docket slot show <ticket> [--job J] --json` that lists the ticket's live slot grants (grant id, job, granted_at, expiry) or an empty list, with no side effects. Skills' grant notices (sk-xr6.121) use it to record a launch that fails before the launcher reads capacity.


## Read first
- `AGENTS.md`; `docket show docket-nwi.70` in `~/dev/utils/docket`.
- The slot journal, lock and replay in docket-core `slots/` (how a grant is issued, expires, is redeemed or released), and `docket slot --help` for the existing verbs and their JSON.
- `crates/docket-core/src/consumer_contract.json` and its release snapshot tests. If docket-z06 (contract v2, PR publishing) has merged by the time you get there, add the command to v2; if not, add it the way z06's report describes, and say which in the report.
- `docs/specs/slots*` or the slot sections of the README, whichever documents slot verbs.


## Tickets
docket-nwi.70

## Skills
- `tdd`: CLI tests at the command seam:
  - a live grant is listed with its id, job and expiry;
  - `--job` filters by job;
  - after expiry, redemption or release the list is empty, exit 0;
  - an unknown ticket gives an empty list, not an error.
- A test that the journal and lock files are byte-identical before and after `slot show`, including while a lapse pause is active.
- Run verify-slots.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only: it never ranks, issues, lifts a lapse pause, redeems or releases. It works outside a checkout like `slot notice`.
- Empty result is success with `[]`, not a refusal.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-z06 (contract v2, publishing), docket-4a0 (gate lanes, publishing), docket-8xg.1 (pause; touches grants and adds a paused pickup), docket-n0r.8. docket-nwi.67 (slot notice) just merged; follow its patterns.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests above pass and were seen failing first.
- Final gates, recorded from the main checkout in this order:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.70 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-slots/verify-slots.sh'`
- Report with the command's usage and JSON shape, `## Try it` and `## Review notes`. Send `[docket-nwi.70 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.70 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.70-slot-show. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
