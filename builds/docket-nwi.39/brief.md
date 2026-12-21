# Brief: docket-nwi.39

## This build
- Ticket: docket-nwi.39
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.39-parked-hold on feat/docket-nwi.39-parked-hold
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.39-parked-hold
- Base: ebdd0daba673438d93aeee15b92ad090c3724963
- Report: ~/dev/utils/docket/builds/docket-nwi.39/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket can be held on a project the owner parked: `docket hold ID --reason TEXT --waits-on 'parked-repo:/absolute/main/checkout'`. Such a hold has no owner step and no one-hour expiry, the ticket stays accounted as held while that project is parked, and once a successful coordinator read shows the park is gone docket exposes a resume signal while keeping the hold until it is released.


## Read first
- `AGENTS.md`; `docket show docket-nwi.39` in `~/dev/utils/docket`.
- The asker's reasoning: `~/dev/utils/skills/builds/sk-xr6.58/report.md`, section "Docket change needed" (read only; change nothing in the skills repo).
- The existing hold kinds and their state machine: start from `crates/docket-core/src/stalled.rs`, `crates/docket-core/tests/stalled.rs`, `crates/docket-core/tests/slot_holds.rs`, `crates/docket-cli/src/write.rs` (the `hold` command) and `crates/docket-cli/tests/stalled.rs`. Find how `condition:` and `instruction:` holds are typed, persisted and kept out of the stale-hold list; the new kind sits beside them.
- How parked projects and checkout keys are read: `docket coordinator --json` and its code (`source: parked`), `crates/docket-cli/tests/unpark_wake.rs`, `crates/docket-cli/tests/tests/coordinators.rs`.


## Tickets
docket-nwi.39

## Skills
- `tdd` at the CLI seam (`crates/docket-cli/tests/`), one failing test first for each line under Done when.
- `principles` → state-machine-skeleton: the hold kinds are a declared table; add the kind there, not as a side branch.
- `verify-before-claiming`.


## Decisions already made
- The target is written exactly as `parked-repo:` followed by the absolute path of a main checkout, and must equal one of the checkout keys docket's coordinator read reports. Validation happens at write time: unknown path refused, project not parked refused, each with a message that says what to do.
- `waits_on` is persisted typed and shown in `docket hold --list --json` and wherever holds already appear in JSON; `reason` stays display text.
- It is a coordinator wait: no owner step is created, it never appears in the owner's steps, and it has no one-hour expiry.
- The resume signal appears only after a successful coordinator read shows the project is no longer parked. A failed read or a missing checkout is not a return. The hold is never released by docket itself.
- Existing duplicate-ask diagnostics stay as they are.
- No window change. If you find the window needs a new label to show this hold, stop and tell me; do not add one.


## Scope and boundaries
- `crates/docket-core` and `crates/docket-cli` hold, stalled and board/held output code and their tests; README or `docs/` lines that list the `--waits-on` kinds (the CLI help text too).
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- The skills side (go-state.py, go-queue.md) is not yours; say in the report exactly which JSON fields it should read.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (ebdd0dab). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, run focused tests while you work, and wrap long test runs in `timeout 600`.
- Running siblings: docket-xg4.44 (Stalled rule: changes which tickets count as Stalled in `crates/docket-core/src/stalled.rs` and the Go ledger; expect to meet it at merge, keep your change to the hold kinds small and separate), docket-xg4.46, docket-xg4.40, docket-sux (window only).


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Tests pass for: refused for an unregistered path; refused for a project that is not parked; accepted for a parked one with typed `waits_on` in `docket hold --list --json`; not reported as a stale hold after more than an hour; after the park is removed, held and board output show the project path and the resume signal and the hold is still present; a failed coordinator read is not a return; a second ask on the ticket is still diagnosed as a duplicate.
- Final gate from the main checkout's root (it reads your branch and takes a machine-wide gate slot itself; the queue is long today, and a timeout spent entirely queued is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.39 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.39 report] PATH`, with the exact JSON shapes added and a `## Review notes` section.

- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.39 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.39-parked-hold. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
