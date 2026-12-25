# Brief: docket-nwi.52

## This build
- Ticket: docket-nwi.52
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.52-turn-zero-idle on fix/docket-nwi.52-turn-zero-idle
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.52-turn-zero-idle
- Base: 7a422b75ccd0770afece2a6110f3cbfde73ea1b8
- Report: ~/dev/utils/docket/builds/docket-nwi.52/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A build slot is never held twice. A fresh build terminal that reports idle on turn zero, between having no status and working, must not free its slot. Ticket: docket-nwi.52 (`docket show docket-nwi.52`).


## This round
Your round 2 is accepted. Since then docket-nwi.53 (`docket slot withdraw`) merged as #595 into the same slot code, and publish's merge of main conflicted in `.agents/skills/verify-slots/SKILL.md` and `crates/docket-core/src/slots/reading/capacity_model.rs` (lifecycle.rs, reading.rs and history.rs auto-merged). I aborted that merge; your head is back at `abd9b73d`, clean.

1. Merge cached `origin/main` (it must contain "Merge pull request #595"; if not, tell me): `git merge --no-ff -m "chore(docket-nwi.52): merge main into fix/docket-nwi.52-turn-zero-idle" origin/main`.
2. Resolve so the model and the skill doc cover both: your startup (turn-zero idle) behaviour and nwi.53's withdrawal. Check the auto-merged `reading.rs` and `lifecycle.rs` too: a withdrawn ask and a startup reservation must not double-count or free each other's slot. Say in the report how you resolved each file and what the model's state count and bound are now.
3. Rerun the focused slot tests, then `verify-slots`, `verify-collisions` and the final gate once. Send `[docket-nwi.52 report] PATH`.

## Read first
- `docket show docket-nwi.52`: the shortest sequence and the two code sites (`crates/docket-core/src/slots/reading.rs:1108` `turn_evidence`, `reading.rs:631` `event`).
- `builds/docket-nwi.15/report.md` in the main checkout: the verifier that found it. Its branch `test/docket-nwi.15-verify-slots` (head 3cb9e81c, not merged yet) adds `.agents/skills/verify-slots/` and the pinning test `crates/docket-cli/tests/slot_lock.rs:289`. Merge that branch into yours first, so you fix against the verifier. Use the merge title `chore(docket-nwi.52): merge test/docket-nwi.15-verify-slots`.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-nwi.52

## Skills
- `tdd`. The red tests already exist on nwi.15's branch: the pinned startup sequence in the verify-slots model, and the `slot_lock.rs` startup test. Flip them from "overflow found" to "bound holds", and keep them red until the fix.
- Add a test that a build that really worked and then went idle still frees its slot.
- `diagnosing-bugs` if the fix isn't where the ticket says. `verify-before-claiming` before the report.


## Decisions already made
- Grant IDs, expiry and redemption stay as they are (docket-nwi.32, docket-nwi.33).
- The fix belongs in the slot reader's evidence and event rules, not in the launcher.


## Scope and boundaries
In: `crates/docket-core/src/slots/`, the verify-slots model and `crates/docket-cli/tests/slot_lock.rs`.
Out: collision admission, the window, anything in the skills repo.
Running siblings: docket-p9m.25 (window pull-card tests), docket-c9s.9 (window Board/Graph), fix rounds for 1ph.10, nwi.45, nwi.46 and nwi.51. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
Main 7a422b75 fails two window pull-card tests until docket-p9m.25 lands. If they're the only gate failures, report with the gate log and don't touch them.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The pinned sequence holds its bound and the full verifier passes: `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.52 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names, the fix in one paragraph, and `## Review notes`. Send `[docket-nwi.52 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.52 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.52-turn-zero-idle. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
