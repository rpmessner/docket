# Brief: docket-nwi.15

## This build
- Ticket: docket-nwi.15
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.15-verify-slots on test/docket-nwi.15-verify-slots
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.15-verify-slots
- Base: 3e2e00f5c2f8f61469af7e5704ff84ddb433b1c9
- Report: ~/dev/utils/docket/builds/docket-nwi.15/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A `verify-slots` skill that proves granted plus running build slots never exceed the machine's total, even when two readers take the machine lock, read, grant, redeem and finish in any order. Tickets only waiting don't count.


## Read first
- `AGENTS.md`; `docket show docket-nwi.15` in `~/dev/utils/docket`; `docs/specs/build-slots.md` and `docs/specs/build-slots.design.md`.
- The finished sibling proof to copy in shape: `.agents/skills/verify-collisions/` and `crates/docket-core/src/slots/reading/collision_model.rs`.
- The saved start: `git show 53100828` (branch `wip/docket-nwi.15-slot-model`): a `verify-slots` skill, `capacity_model.rs` (about 1,250 lines) and `crates/docket-cli/tests/slot_lock.rs`. It is unreviewed and was never gated. The older attempt `9b45cf08` on `feat/docket-nwi.15-slot-proof` preserved an idle-launch counterexample. Its reports (`report.md`, `report-r2.md`: 'a second counterexample') are in `~/.local/state/dispatch/abandoned/docket-nwi.15-slotproof/`. Read them, and check whether docket-nwi.27 and later fixes closed that sequence.


## Tickets
docket-nwi.15

## Skills
- Start by cherry-picking `53100828` onto your branch. Then read it critically: keep what is right and fix the rest, rather than taking it as done.
- `tdd`: planting an overflow (for example, a grant that skips the count) must make the check fail with a short trace. Report each seeded mutation and its trace, then restore it.
- `verify-before-claiming`.


## Decisions already made
- Same shape as verify-collisions: the exhaustive search runs only through the skill's script, which sets an opt-in environment variable. It stays out of the default `cargo test`, so the gate isn't slowed. No `#[ignore]` and no `github.com` text outside `forge.rs` (the text guard and `host_protocol_stays_in_forge` enforce both).
- If the check finds a real overflow in today's code, pin it as a named known gap in the skill and tell me. Don't change slot behavior here.
- docket-nwi.32 and docket-nwi.33 (merging soon) fix gaps the saved work names. If an assertion still pins one of those, note it in the report.


## Scope and boundaries
- Paths: `.agents/skills/verify-slots/`, `.claude/skills/verify-slots`, `crates/docket-core/src/slots/reading/capacity_model.rs`, `crates/docket-core/src/slots/reading.rs`, `crates/docket-cli/tests/slot_lock.rs`. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main`. The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-p9m.19.10 (unknown footprint, same `slots/reading/` folder), docket-e7x.6, docket-e7x.4.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- `verify-slots.sh` passes and says how many states it explored. The seeded mutations were each caught.
- Final gates from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.15 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.15 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.15-verify-slots. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
