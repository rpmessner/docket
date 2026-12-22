# Brief: docket-p9m.19.11

## This build
- Ticket: docket-p9m.19.11
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-p9m.19.11-late-fail on fix/docket-p9m.19.11-late-fail
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.11-late-fail
- Base: a515236565aa4e19d0a5eee2fd3be231c02a3e42
- Report: ~/dev/utils/docket/builds/docket-p9m.19.11/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Close collision gap 2: a launcher that reports `launch-failed` after its build ran and edited files can no longer free that file for another ticket. The formal check's two-reader trace then ends in exclusion, not an overlap.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.11` in `~/dev/utils/docket`.
- `.agents/skills/verify-collisions/SKILL.md` (Known gaps, item 2, with the shortest trace), `docs/specs/collision.md` decisions 3, 4 and 6 and its lifecycle table.
- `verify_failed_launch`, `project_facts` and `read_with` in `crates/docket-cli/src/slots.rs`; `crates/docket-core/src/slots/reading/collision_model.rs` (`a_late_launch_failure_needs_fresh_evidence`).


## Tickets
docket-p9m.19.11

## Skills
- `tdd`: first make the formal check require exclusion in `a_late_launch_failure_needs_fresh_evidence` and see it fail on the known trace. Add a CLI test: a late `launch-failed` after edits in the worktree is refused and names the worktree. Also add one where an untouched worktree still frees the slot.
- `verify-collisions` skill (its script) and `verify-before-claiming`.


## Decisions already made
- The owner filed this under the collisions epic (docket-q-bba744988f7e7f6d). Do not change any property to absorb the gap.
- Choose between (a) refusing a late `launch-failed` when the ticket's worktree has edits or commits past its base, and (b) making the grant revalidate Git evidence read under the lock. Prefer whichever keeps the machine lock short, and explain the choice in the report.
- When the gap closes, move it out of the skill's Known gaps list, as that section says.


## Scope and boundaries
- Paths: `crates/docket-core/src/slots/`, `crates/docket-cli/src/slots.rs`, `collision_model.rs`, `.agents/skills/verify-collisions/`. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (`a5152365`), which passes the full gate again.
- The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running sibling on the same files: docket-p9m.19.10 (gap 1: an unknown footprint may start alone). Keep your edits to gap 2's code and test; expect a small merge in `SKILL.md` and `collision_model.rs`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed first. `verify-collisions.sh` passes with gap 2 removed from the known gaps.
- Final gates from the main checkout's root, in order:
  1. `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.11 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Report sent as `[docket-p9m.19.11 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.11-late-fail. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
