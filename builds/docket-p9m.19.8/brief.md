# Brief: docket-p9m.19.8

## This build
- Ticket: docket-p9m.19.8
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-p9m.19.8-obs-lock on fix/docket-p9m.19.8-obs-lock
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.19.8-obs-lock
- Base: 6ee38e4a65850acb191ccfe78d667acd3f6b8841
- Report: ~/dev/utils/docket/builds/docket-p9m.19.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Pull observations never lose a row because their lock was briefly busy, and a recording failure that does happen is reported instead of dropped. This is also the flake that has failed several gates today (`pull::observations::tests::records_pin_changes_without_capacity_and_keeps_a_return_to_an_earlier_pin`, `Kind(WouldBlock)`), on Linux and on macOS under load.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.8` in `~/dev/utils/docket`: Details name the code (`pull::observations::record_in` in `crates/docket-core/src/pull/observations.rs`, `try_lock()`; the window's `drop(observations::record(...))` in `crates/docket-window/src/pulls/forge.rs`) and the cause (an flock lock is shared with a forked child until it execs).
- How other record writers in docket-core wait for a lock (for example `crate::capacity::lock_within` with `LOCK_WAIT`, used by `pull/sent_back.rs`): use the house's existing bounded wait, don't invent one.


## Tickets
docket-p9m.19.8

## Skills
- `diagnosing-bugs`: reproduce first, deterministically: hold the observations lock from another handle for a moment and show the row is lost today.
- `tdd`: that reproduction is the failing test.
- `verify-before-claiming`.


## Decisions already made
- Wait for the lock with the existing bounded wait; never block the window's paint path (the recorder already runs off it: confirm, and say where).
- A recording failure after the wait is surfaced where the window already surfaces background failures (a log line or existing status; no new look in the window). If nothing exists to carry it, stop and tell me rather than adding window text.
- No change to what an observation row contains.


## Scope and boundaries
- `crates/docket-core/src/pull/observations.rs` and its tests; the one call site in `crates/docket-window/src/pulls/forge.rs`.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (6ee38e4a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-xg4.46 and docket-xg4.35 (also in `crates/docket-window/src/pulls/`, the cards and pictures list, not the recorder call), docket-ys4, docket-nwi.35, docket-e7x.4, docket-nwi.40, docket-nwi.30.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- `cargo test -p docket-core --lib pull::observations` passes, including the new test that holds the lock from another handle and checks the row still lands; run that test module 30 times in a row under load and report the count of failures (expected 0).
- A forced recording failure is reported, with a test.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.8 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-p9m.19.8 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.8-obs-lock. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
