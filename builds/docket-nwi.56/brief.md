# Brief: docket-nwi.56

## This build
- Ticket: docket-nwi.56
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.56-ask-granted on fix/docket-nwi.56-ask-granted
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.56-ask-granted
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-nwi.56/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.56: `docket slot ask <ticket> <job>` on a ticket that already holds a live grant for that job (or is already waiting) prints only "Try: docket slot ask --help". It should say the slot is already granted, for which job, and when the grant expires; or that the ask is already queued. Ticket: `docket show docket-nwi.56`.


## Read first
- `AGENTS.md`; `docket show docket-nwi.56`.
- The `slot ask` command and its refusals in `crates/docket-cli/src/` (search for the ask handler and where it returns the usage error), and the grant/wait reads it can use.
- `crates/docket-cli/tests/slots.rs` for fixtures that create grants and waits.


## Tickets
docket-nwi.56

## Skills
- `tdd`: a CLI test that asks `after_pick` twice; the second exits with a message naming the live grant, its job and its expiry. A second test for an ask that is already waiting. Show both failing first.
- `verify-slots` if you touch the slot lifecycle (a message-only change shouldn't); `verify-before-claiming`.


## Decisions already made
- Message only: grant rules, expiry and exit codes for other errors stay as they are. Keep a non-zero exit for the redundant ask unless an existing contract says otherwise; say which in the report.
- Times in the message as the CLI prints them elsewhere.


## Scope and boundaries
In: the refusal text and its tests. Out: the slot ranker and lifecycle.
Running siblings: docket-e7x.9 (updater check-ins), docket-1ph.17 (design round); docket-nwi.55 (slot ranking in `crates/docket-cli/src/slots.rs`) is publishing, so keep edits to that file small and say which lines you touched.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Small.
- The new tests fail before the fix and pass after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.56 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-nwi.56 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.56 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.56-ask-granted. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
