# Brief: docket-p9m.19.18

## This build
- Ticket: docket-p9m.19.18
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.18-leftover-branch on fix/docket-p9m.19.18-leftover-branch
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.18-leftover-branch
- Base: 817b4155200cfae0b94d04d05acab84165a58a85
- Report: ~/dev/utils/docket/builds/docket-p9m.19.18/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-p9m.19.18: a closed ticket still blocks other builds through `unknown_footprint` when a leftover branch of it remains (a second pull request closed unmerged), even though its build is gone. Ticket: `docket show docket-p9m.19.18`.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.18` and `docket show docket-p9m.19.12` (the release rule it added and its PR); `docs/specs/collision.md`.
- `crates/docket-core/src/doc/loop_record.rs`, `crates/docket-core/src/slots/collision/git.rs`, `crates/docket-core/src/slots/reading.rs`.


## Tickets
docket-p9m.19.18

## Skills
- `diagnosing-bugs` first: reproduce in a fixture (closed ticket; merged build branch deleted; a second `<kind>/<ticket>-<slug>` branch whose PR was closed unmerged, local and on a fake origin) and show which check keeps the claim. Confirm or refute the leftover-branch guess.
- Then `tdd`: the closed ticket stops blocking; with an open PR on the leftover branch it still blocks; open and held tickets keep their claims.
- `verify-collisions` (required) and `verify-before-claiming`.


## Decisions already made
- Slot decisions change only for this case. Don't widen the rule beyond closed tickets.


## Scope and boundaries
In: the release rule and its tests. Out: the history writer (docket-nwi.60, merged) and capacity's Git reads (docket-nwi.59, merged), except where the rule lives.
Running siblings: docket-xg4.51, docket-xg4.52 (window footer); docket-e7x.11 (publishing; updater check-ins). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Never name or describe the work project; use made-up fixtures.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Fixture reproduces red before, green after; verify-collisions passes.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.18 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-p9m.19.18 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.18-leftover-branch. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
