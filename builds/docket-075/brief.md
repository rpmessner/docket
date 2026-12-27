# Brief: docket-075

## This build
- Ticket: docket-075
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-075-stalled-local on fix/docket-075-stalled-local
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-075-stalled-local
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-075/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-075: two follow-ups to docket-vbd. A Go ticket blocked by a Backlog ticket in the *same* repo, with an open owner ask naming that blocker or its epic, is accounted as waiting on that ask, not stalled. The window's stalled list gives the same accounting as `docket stalled` (it passes no foreign asks today).


## Read first
- `AGENTS.md`; `docket show docket-075` and `docket show docket-vbd` in `~/dev/utils/docket`.
- docket-vbd's change is not merged yet. It is on local branch `fix/docket-vbd-stalled-asks` (commit 14285ff8, PR publishing now). **First step: `git merge --no-edit fix/docket-vbd-stalled-asks` into this branch** and build on top of it. Its report: `builds/docket-vbd/report.md`.
- `crates/docket-core/src/stalled.rs` (`waiting()`, the Backlog arm, `foreign_asks`, `ForeignAsk::names`), `crates/docket-window/src/go/pickup.rs` (passes `foreign_asks: &[]`), and how the window gets its stalled evidence.


## Tickets
docket-075

## Skills
- `tdd`: core tests for the same-repo case (step and question, by ticket and by evidence, including an ancestor epic); no ask, or a closed one, stays stalled. A window test (or the window's go/pickup reader test) showing the cross-repo case from docket-vbd as blocked_by there too.
- `verify-before-claiming`, `code-review`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Reuse vbd's matching rule: an open ask names the blocker, or one of its ancestor epics, by ticket or evidence. For the same repo, read asks once from this repo.
- Reuse the existing `blocked_by` kind; contract unchanged.
- The window reads asks off its UI thread, the same way it reads other ticket data; no new network reads.


## Scope and boundaries
- In: docket-core stalled accounting, the window's go/pickup evidence, tests. Out: hold, the contract.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-vbd (publishing; you build on it), docket-n0r.5 (window: settings screen and Projects menu; keep to go/pickup), docket-q9m.1, docket-q9m.2, docket-n0r.12, docket-cfm.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
Small.
- The tests above pass.
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-075 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report at the report path in the `pr` skill's format, then `## Review notes`. Say which commits are vbd's and which are yours. Send `[docket-075 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-075 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-075-stalled-local. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
