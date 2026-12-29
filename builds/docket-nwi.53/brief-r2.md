# Brief: docket-nwi.53

## This build
- Ticket: docket-nwi.53
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.53-slot-withdraw on feat/docket-nwi.53-slot-withdraw
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.53-slot-withdraw
- Base: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c
- Report: ~/dev/utils/docket/builds/docket-nwi.53/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Add `docket slot withdraw TICKET JOB`: a coordinator takes back a finishing slot ask it no longer needs, and an unredeemed grant for that ask is returned at once. Ticket: docket-nwi.53 (`docket show docket-nwi.53`). Today a stale `fix_round` ask keeps being re-granted, and each grant holds a finishing slot until it lapses.


## This round
Your report was accepted on 2026-12-23. This is a fresh Claude Code session on the same worktree (the Pi session hit its usage limit). The round is a merge of current main, then the gates again; no behaviour change.

1. The coordinator aborted the unfinished merge of an older main; check `git status` is clean at your accepted head before going on.
2. Merge cached `origin/main` (it must contain "Merge pull request #591"; if not, tell me): `git merge --no-ff -m "chore(docket-nwi.53): merge main into feat/docket-nwi.53-slot-withdraw" origin/main`. Main now has docket-nwi.46 (stop frees slots), docket-nwi.57 and docket-nwi.60 (collision changes in `slots/reading.rs` and `collision_writes.rs`) and docket-nwi.59. Keep both sides' behaviour; regenerate any slot model fixtures with their own generator rather than by hand. Say in the report which files conflicted and how you resolved each.
3. Rerun your focused slot tests, then `verify-slots` and `verify-collisions`, then the final gate once. Send `[docket-nwi.53 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-nwi.53`.
- `crates/docket-core/src/slots/` (journal, history replay, reading/ranker, lifecycle table) and the `docket slot` CLI (`ask`, `redeem`, `launch-failed`, `release`).
- `.agents/skills/verify-slots/` and `.agents/skills/verify-collisions/`: both checks must cover the new event.
- `docs/coordinator.md` is the coordinator's; don't edit it.


## Tickets
docket-nwi.53

## Skills
- `tdd` at the CLI seam (`crates/docket-cli/tests/slots.rs`). Write each test red first:
  - Ask a `fix_round` slot, then withdraw it: no grant is issued and the ask is gone from `docket capacity --json`.
  - Withdraw while a grant is live but unredeemed: the grant ends and its slot goes to the next waiting job.
  - Withdraw after redeem is refused with a message naming `launch-failed`/`release`.
  - Withdraw with no matching ask is a clear no-op or error (pick one, say which).
  - Replay across a fresh process doesn't duplicate the event.
- Add the withdrawal to the verify-slots model so the bound holds with it.
- `verify-before-claiming`.


## Decisions already made
- Explicit command only, `docket slot withdraw TICKET JOB`. Dropping an ask automatically when a PR head moves is out of scope for this build; mention it in the report as a follow-up idea.
- State changes stay in the lifecycle table (`docket-fsm`), as data.


## Scope and boundaries
In: the slots core, the `docket slot` CLI, its tests, the verify-slots model, and the CLI help.
Out: grant expiry, redemption and collision admission; the window.
Running siblings: docket-nwi.46 (owner stop frees slots) touches `slots/reading.rs`, `slots/history.rs` and `crates/docket-cli/tests/slots.rs`. Expect overlap there; keep your change narrow and say which files overlap. Don't merge its branch.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail on SSH from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The tests above fail before and pass after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.53 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the red and green test names and `## Review notes`. Send `[docket-nwi.53 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.53 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.53-slot-withdraw. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
