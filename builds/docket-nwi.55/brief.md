# Brief: docket-nwi.55

## This build
- Ticket: docket-nwi.55
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.55-end-stage-slot on fix/docket-nwi.55-end-stage-slot
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.55-end-stage-slot
- Base: 12579cc532342c47ba0bf1d88511fe48c7b8ae18
- Report: ~/dev/utils/docket/builds/docket-nwi.55/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.55: an approved, open ticket whose loop record is at stage `end` after `closeout.py retire --keep` never gets a build slot. Ticket: `docket show docket-nwi.55` (its body and its note from foreman).


## Read first
- `AGENTS.md`; `docket show docket-nwi.55`.
- How an unclaimed Go ticket becomes a slot ask: `crates/docket-core/src/remote/notify.rs` (the `unclaimed` filter and `slot_waits`), the slot ranker and reader in `crates/docket-core/src/slots/`, and `crates/docket-cli/src/capacity.rs` `queue` (it counts the ticket under `excluded.unclaimed`).
- The `docket hold --waits-on <ticket>` refusal "This hold is a slot wait" (the note asks to cover it).


## Tickets
docket-nwi.55

## Skills
- `diagnosing-bugs` first: reproduce with a CLI fixture (Go, open, loop stage `end`, no hold, no PR, no step or question) and show no ask and no grant. Then `tdd`: the same fixture gets a `build` ask and a grant once a slot is free.
- `verify-slots` (the slot queue is shared by every repo) and `verify-before-claiming`.


## Decisions already made
- A closed ticket at `end` stays out of the queue.
- If stage `end` is meant to exclude it, stop and tell me before choosing the other fix the ticket describes.


## Scope and boundaries
In: slot asking for this case, its tests, and the hold refusal message if it needs to name the way out. Out: retire itself.
Running siblings: docket-e7x.10 and docket-e7x.9 (updater scripts), docket-1ph.16, docket-xg4.49, docket-xg4.50 (design rounds).
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new test fails before the fix and passes after; the verify-slots checks pass.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.55 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-nwi.55 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.55 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.55-end-stage-slot. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
