# Brief: docket-p9m.19.16

## This build
- Ticket: docket-p9m.19.16
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.19.16-rebuild-new on fix/docket-p9m.19.16-rebuild-new
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.16-rebuild-new
- Base: 58aa75d77bb3a2227f2b6c9503b8d426cc1a286f
- Report: ~/dev/utils/docket/builds/docket-p9m.19.16/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-p9m.19.16. When a ticket gets a fresh build after an earlier one was retired (including `--keep`) or abandoned, the slot reader ranks it as a new start, with its own worktree's footprint, and grants it like any other new build. Today:
- foreman's fm-0v5.8 is ranked `fix_round`, with `unknown_footprint`, candidate true and blockers `[]`, while `launch.py` asks for `new`;
- docket-nwi.15 is ranked `resume`, with 8 stale paths from an abandoned build.

Neither is ever granted.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.16` in `~/dev/utils/docket` (it quotes the real wait-history lines).
- `crates/docket-core/src/slots/collision.rs` `evaluate()`: an incomplete candidate footprint yields `UnknownFootprint` even with no blockers.
- `crates/docket-core/src/slots/reading.rs` and `crates/docket-core/src/slots/collision/git.rs`: how the job kind (`new`, `fix_round`, `resume`) and the candidate's footprint are chosen for a ticket with an earlier build, and how retirement evidence is read (docket-p9m.19.12 added the retirement release).
- `docs/specs/build-slots.md` and the collision spec under `docs/specs/`; `.agents/skills/verify-collisions/SKILL.md`.
- Live evidence, read-only: `rg '"ticket":"docket-nwi.15"' ~/.local/share/docket/wait-history.jsonl | tail -n 3`, and the same for `fm-0v5.8`. Never write that file.


## Tickets
docket-p9m.19.16

## Skills
- `tdd` at the CLI seam: `docket capacity --json` with the fake Herdr, Git and forge fixtures in `crates/docket-cli/tests/slots.rs`. Reproduce both shapes first: retired with `--keep` then prepared again with no commits, and abandoned with old branches left.
- `verify-collisions`, `diagnosing-bugs`, `code-review`, `verify-before-claiming`.


## Decisions already made
- A retired or abandoned build ends that build's finishing tier. A newly prepared build is a `new` start, and its footprint comes from its own worktree: complete and empty until it commits.
- Real fix rounds and resumes of a live build (same terminal, or a later report round) stay `fix_round` or `resume`.
- Decide, and pin with a test, whether an unknown candidate with no blockers should be refused at all. Say what you chose and why in the report. If the specs already decide it, follow them and quote them.
- The owner decided (docket-q-98bfa5d04f8c8b4a) that `tickets/` and `builds/` paths never collide. docket-p9m.19.14 is building that; don't duplicate it.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- Your base is `main`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings in the same area (keep edits local; publish merges main):
  - docket-p9m.19.13 (held builds shown in capacity and ready);
  - docket-p9m.19.14 (records PR footprints, records never collide);
  - docket-p9m.19.15 (records PR and in_review).

  Reviewed and publishing in `slots/reading.rs`: nwi.33, nwi.34, nwi.45 and nwi.46.
- Protected files (lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`) need owner approval: ask first.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Red then green tests for both reproduced shapes, plus a live fix round still ranked `fix_round`.
- Gates, run from the main checkout with `closeout.py gate`, in this order:
  1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Report sent as `[docket-p9m.19.16 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.19.16-rebuild-new. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
