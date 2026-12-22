# Brief: docket-p9m.19.12

## This build
- Ticket: docket-p9m.19.12
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.12-claim-release on fix/docket-p9m.19.12-claim-release
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.12-claim-release
- Base: 7db0b7b17d5e899adfb210d94a813d7c285d6ae9
- Report: ~/dev/utils/docket/builds/docket-p9m.19.12/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
With collision enforcement on, a finished build stops blocking other builds. That means a retired design round, or a closed ticket whose build is gone. Today its started claim stays forever, so a later build on the same files waits while slots are free. A work project on the Mac has six approved tickets stuck on this, ahead of a beta in the week of 2027-01-04.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.12` in `~/dev/utils/docket`, including all three notes from the Mac checks session (the third corrects the second).
- `crates/docket-core/src/doc/loop_record.rs`: `LoopRecord::abandoned()` (~line 249) drops a claim only on a last move to `end` with reason exactly "retired without a pull request" and evidence starting "retire --".
- `crates/docket-core/src/slots/collision/git.rs`: `build_roster` (~160-210).
- `crates/docket-core/src/slots/reading.rs` (~1318, ~1424): where started claims are read; closed tickets are not checked.
- `.agents/skills/verify-collisions/SKILL.md`, and `crates/docket-core/src/slots/reading/collision_model.rs`.
- The dispatch side, read only: `~/dev/utils/skills/skills/dispatch/scripts/closeout.py` `retire --design-round`, which writes no such `end` line (`remove_branch` ~2060). Older dispatch writes no stage log at all.


## Tickets
docket-p9m.19.12

## Skills
- `tdd`, with fixtures at the collision reader seam:
  - A design round retired with no worktree or branch left no longer blocks a later ticket on the same paths.
  - A closed ticket with no build and a merged pull request no longer blocks.
  - A design round retired while its worktree still exists still blocks.
  - A new start and the build after a design pick reach the same verdict for the same blockers (the Mac case: they disagreed).
  - Guard only: a ticket never appears among its own blockers, in the reader and in the recorded verdict.
- `verify-collisions`: add the release to the model and keep every property.
- `verify-before-claiming`.


## Decisions already made
- Release a started claim only when the ticket's build is gone (no worktree, no branch, no live terminal, no open or unmerged pull request) and either the ticket is closed or its loop record ends in any retire. Do not key it on one exact reason string. The ticket being closed is not enough on its own.
- New admission and the finishing path (the build after a pick, fix rounds) must use the same released-claim rule.
- What a live build or open pull request claims does not change. The unknown-footprint rule for new tickets (docket-p9m.19.10) does not change. Dispatch's retire wording is not edited here; a skills follow-up may still log design-round retires to `end`.
- In the report, give any new or changed JSON field dispatch reads, with the `launcher_fields` line for it.


## Scope and boundaries
- The paths in the ticket's Touches and their tests, plus the verify-collisions skill's model and SKILL.md if the release must be added there. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Stop and ask if one seems needed.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in slot code:
  - docket-nwi.33 (redeem every grant) and docket-nwi.37 (stopped builds rejoin), both accepted and publishing.
  - docket-nwi.34 (lapsed grants), building.

  Merge `origin/main` before your final gate.
- Do not touch any Mac. The Mac checks session confirms afterwards.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the change (except the self-blocker guard, which may pass first; say so).
- Final gates from the main checkout's root, in order: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.12 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-p9m.19.12 report] PATH`, with a `## Review notes` section and what the Mac checks session should check on the stuck project, without naming it.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.12 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.12-claim-release. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
