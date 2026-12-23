# Brief: docket-nwi.32

## This build
- Ticket: docket-nwi.32
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.32-self-release on fix/docket-nwi.32-self-release
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.32-self-release
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.32/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A `--self` build gives its slot back once it is released and its terminal closes: `docket slot release` while the terminal is still working must not leave a slot held (running 1, free 0) after the terminal closes.


## Read first
- `AGENTS.md`; `docket show docket-nwi.32` in `~/dev/utils/docket`.
- `crates/docket-core/src/slots/reading.rs` (the `ungranted` start, `SelfCompletion`, `Action::TakeSelf`, release handling) and `crates/docket-core/src/slots/` state machines; `docket slot self|release --help`.


## Tickets
docket-nwi.32

## Skills
- `tdd`: a core or CLI test that runs `slot self`, then `slot release` while the ticket's terminal is working, then the terminal closes, and checks `docket capacity` shows the slot free again. It fails today.
- `verify-before-claiming`.


## Decisions already made
- The ticket names the formal check in `.agents/skills/verify-slots/` and `capacity_model.rs` (docket-nwi.15). That work is not on `main`: it sits unreviewed on `wip/docket-nwi.15-slot-model`. Do not merge or copy it. Prove the fix with your own test against the real binary; in the report, say which known-gap assertion in that branch's verify-slots should flip, so it can be updated when that work lands.
- The never-over-the-total property must keep holding; the fix is the slot being given back, not a new way to take one.


## Scope and boundaries
- `crates/docket-core/src/slots/` and `crates/docket-cli` tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Changes to slot admission or release: run the repo skill `verify-collisions` (it applies to grant revalidation and launch-failed/redeem paths) and say what it found.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). That main currently fails the full gate on a test file from pull request 505; docket-p9m.19.9 fixes it and should merge before your gate. If your gate fails only on `host_protocol_stays_in_forge` or the text guard's `#[ignore]` lines in `collision_model.rs`, stop and tell me instead of fixing them.
- The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings in the same folder: docket-nwi.37 (stopped-job rejoin) and docket-nwi.34 (lapsed grants) touch the same slot code; docket-p9m.19.9 edits `collision_model.rs`. Others: docket-e7x.5, docket-nwi.35, docket-nwi.40, docket-w5n.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new test passes and failed before the fix; `cargo test -p docket-core slots` passes.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.32 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.32 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.32 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.32-self-release. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
