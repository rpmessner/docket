# Brief: docket-nwi.46

## This build
- Ticket: docket-nwi.46
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.46-stop-frees-slots on fix/docket-nwi.46-stop-frees-slots
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.46-stop-frees-slots
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-nwi.46/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A build held on an owner stop gives up its build slot, so the queue doesn't freeze behind paused builds. `docket capacity --json` stops counting it in `running`, lists it separately as paused, and the next queued ticket can get the freed slot. Resuming it re-queues it with its place restored, within the build limit: resuming many paused builds never starts more than the limit allows.


## This round
The coordinator is t5cg. Your build is accepted. It can't publish because merging main conflicts: since your head, main took four slot changes in the same code, docket-p9m.19.13 to p9m.19.16 (#521, #522, #523, #524). Those cover held_by for collision waits, records pull requests, rebuilt tickets ranked as new, and records never colliding.

1. Merge the cached `origin/main` into your branch, with the commit message exactly `chore(docket-nwi.46): merge main into fix/docket-nwi.46-stop-frees-slots`. Conflicts are in `crates/docket-cli/src/capacity.rs`, `crates/docket-cli/tests/slots.rs`, `crates/docket-core/src/slots/lifecycle.rs` and `crates/docket-core/src/slots/reading.rs`. Keep both sides' behaviour: your owner-stop freeing slots and `capacity.paused`, plus main's `attempts` and `held_by` and its records-footprint fixture (`ForgeFile { path, change_type }`, `files: Option<…>`).
2. Run the slots, stalled and collision tests (`cargo test -p docket-cli --no-default-features --locked --test slots --test stalled`, plus `cargo test -p docket-core --locked collision`), and the verify-collisions skill: `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`.
3. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Final gate once, from the main checkout's root, running both commands in this order: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 3300 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
4. Report to the path in this brief: how each conflict was resolved, the tests and the gate, and `## Review notes`. Send `[docket-nwi.46 report] PATH` to t5cg. Don't push.

Running siblings: docket-nwi.45 is resolving the same files in its own merge round; docket-nwi.15 is waiting on you both.

## Read first
- `AGENTS.md`; `docket show docket-nwi.46` in `~/dev/utils/docket` (Why now has the incident: running 11 of limit 10, all held builds).
- How a stop instruction becomes a hold today: `docket instruction --stop`, the hold reason "held since the stop", and the dispatch side (`~/dev/utils/skills/skills/dispatch/scripts/instruct.py stop`, read only).
- The slot read: `crates/docket-core/src/slots/reading.rs` (how running builds and holds count against the global and shared limits, `Seen`, `live_builds`), `crates/docket-cli/src/slots.rs`, and the capacity JSON output.
- `.agents/skills/verify-collisions/SKILL.md` before changing admission or slot counting.


## Tickets
docket-nwi.46

## Skills
- `tdd`:
  - A build held on an owner stop is not counted in `running` and appears in a new paused list.
  - The next queued ticket is granted the freed slot.
  - Lifting the stop re-queues the paused ticket at its earlier place and does not exceed the limit when several resume at once.
  - An ordinary hold that waits on another ticket keeps today's behaviour.
  - A held build whose terminal is still running keeps counting as running.
- `verify-before-claiming`.


## Decisions already made
- Identify the pause from the recorded stop instruction, not by matching hold-reason text. If no structured link exists between the hold and the stop, add the smallest record field needed and name it in the report.
- A paused build with a still-live terminal (not actually stopped) still occupies its slot: fail closed.
- The new capacity JSON field is additive and optional. Name it in the report for docket-nwi.47 (consumer contract).
- No window change in this build (Visual change: No). If the window should show paused builds, say so in the report as a follow-up.


## Scope and boundaries
- `crates/docket-core` (slot reading, instruction or hold records) and `crates/docket-cli` (capacity output), plus tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in slot reading:
  - docket-nwi.45 (after-pick job kind; building).
  - docket-nwi.33 (exact grant redeem) and docket-nwi.37 (stopped first build rejoins), both publishing.
  - docket-nwi.34 (lapsed grants; publishing).
  - docket-p9m.19.12 (claim release) merged.

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The new tests pass and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.46 report] PATH`, with a `## Review notes` section and the new JSON field names.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.46-stop-frees-slots. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
