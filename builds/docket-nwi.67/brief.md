# Brief: docket-nwi.67

## This build
- Ticket: docket-nwi.67
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.67-grant-notices on feat/docket-nwi.67-grant-notices
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.67-grant-notices
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-nwi.67/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.67: when a slot grant goes unused, the history shows whether its notice reached the coordinator and what happened next. Add a docket slot verb that appends a grant-linked notice event to the slot history, and show those events per grant in `docket capacity report`.


## Read first
- `AGENTS.md`; `docket show docket-nwi.67` and `docket show docket-nwi` in `~/dev/utils/docket`.
- docket-nwi.66's note `notes/2026-12-27-research-slot-grant-lapses.md`, from its worktree under `~/dev/utils/docket-worktrees/` (branch `research/docket-nwi.66-grant-lapses`) if it isn't on main yet: why delivery couldn't be proven.
- The existing slot verbs (`docket slot --help`: ask, withdraw, redeem, launch-failed) and the slot history and journal code in docket-core; spec `docs/specs/build-slots.md`.
- The skills consumer is sk-xr6.121 (in Backlog): it will call this verb with the route result, the coordinator's read that returned the grant, and launcher attempts or refusals before redemption.


## Tickets
docket-nwi.67

## Skills
- `tdd`: the verb appends one event per call, keyed by grant ID, with a result (for example delivered, refused, failed, read, launch-refused) and a time. An unknown grant ID or an unknown result is refused with exit 2, and nothing is written. Grants, holds and ranking don't change.
- The history replay and the capacity report show the events per grant. A fixture where a notice is delivered, read and redeemed, and one where it is delivered but never read: the report tells them apart.
- Existing report output stays the same unless asked for (add fields; don't rename them).
- `codebase-design` for the event shape; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Docket owns the slot history; skills writes only through this verb, never into files directly.
- The verb records; it never redeems, releases or regrants.
- Settle the exact flags here and name them in the report, so skills can wire sk-xr6.121 to them.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Run the verify-slots checks (`.agents/skills/verify-slots`), because this touches the slot history.
- Running siblings: docket-boo.2 and docket-boo.3 (shared ticket state), docket-n0r.10, docket-n0r.8. #640 (docket-nwi.64, capacity report window) is approved and merging soon; if your report changes conflict with it, ask.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.67 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the verb's usage, the event's JSON shape, how the report shows it, and `## Review notes`. Send `[docket-nwi.67 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.67 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.67-grant-notices. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
