# Brief: docket-nwi.42

## This build
- Ticket: docket-nwi.42
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.42-tilde-paths on fix/docket-nwi.42-tilde-paths
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.42-tilde-paths
- Base: 55b1b39a69c76835d2183edd9acc6d1a406de80d
- Report: ~/dev/utils/docket/builds/docket-nwi.42/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Docket finds a build whose `loop.md` gives its folders as `~/...`: the coordinator lookup and the collision match treat a leading `~/` as the reader's home folder. The skills repo's change that writes such paths (sk-cez) is held on this.


## Read first
- `AGENTS.md`; `docket show docket-nwi.42` in `~/dev/utils/docket`.
- `crates/docket-core/src/doc/loop_record.rs`: `launcher()` and `build_checkout()`; their callers `crates/docket-core/src/coordinator/notices.rs` (about line 76) and `crates/docket-core/src/slots/collision/git.rs` (about lines 99 and 181).
- The asker's detail, read only: `~/dev/utils/skills/builds/sk-cez/review-r3.md` (if present). An existing record with `~/` by hand: `~/dev/utils/skills/builds/sk-6us/loop.md`.
- How docket finds the home folder elsewhere (`docket-platform`); use that, not a new environment read.


## Tickets
docket-nwi.42

## Skills
- `tdd`: failing tests first for each line under Done when.
- `codebase-design`: expand in one place, where a loop record's path field is read, so every caller gets it; do not patch each comparison.
- `verify-before-claiming`.


## Decisions already made
- Only a leading `~/` (and a bare `~`) is expanded. `~user/` and everything else is left as written.
- Every path field of the loop record that docket reads gets the same treatment (Worktree, Report, Brief, and any other you find docket reading); list them in the report.
- Docket does not rewrite the file.
- With no home folder known, the value is left as written and matches nothing; no panic.


## Scope and boundaries
- `crates/docket-core/src/doc/loop_record.rs` and tests beside the two callers.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Change nothing in the skills repo.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-nwi.40 (abandon instruction; reads build identity from the loop record, same file), docket-nwi.30 (slot ranks), docket-ys4, docket-nwi.35, docket-e7x.4.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: `launcher()` finds the coordinator for a record whose Worktree is `~/x` when the terminal's folder is the full path; the collision match holds for a `~/` record; a full-path record behaves as before; `~user/x` is left alone; no home folder known leaves the value as written without a panic.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.42 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.42 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.42 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.42-tilde-paths. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
